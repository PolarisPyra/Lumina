=== FUN_14006e9d0 14006e9d0

int FUN_14006e9d0(ushort *param_1)

{
  ushort uVar1;
  int iVar2;
  
  iVar2 = 0;
  uVar1 = *param_1;
  if (uVar1 != 0) {
    do {
      if ((uVar1 < 0x30) || (0x39 < uVar1)) {
        if ((ushort)(uVar1 - 0x61) < 0x1a) {
          iVar2 = iVar2 * 0x24 + -0x57;
        }
        else {
          if (0x19 < (ushort)(uVar1 - 0x41)) goto LAB_14006ea27;
          iVar2 = iVar2 * 0x24 + -0x37;
        }
        iVar2 = iVar2 + (uint)uVar1;
      }
      else {
        iVar2 = (uint)uVar1 + (iVar2 * 9 + -0xc) * 4;
      }
LAB_14006ea27:
      uVar1 = param_1[1];
      param_1 = param_1 + 1;
    } while (uVar1 != 0);
  }
  return iVar2;
}


=== FUN_14006e850 14006e850

longlong * FUN_14006e850(longlong *param_1,longlong *param_2,longlong *param_3)

{
  int *piVar1;
  int iVar2;
  char cVar3;
  longlong lVar4;
  longlong *plVar5;
  longlong lVar6;
  longlong *plVar7;
  longlong *plVar8;
  
  plVar7 = (longlong *)*param_1;
  if ((param_2 == (longlong *)*plVar7) && (*(char *)((longlong)param_3 + 0x19) != '\0')) {
    FUN_14006ed30(param_1,param_1,plVar7[1]);
    plVar7[1] = (longlong)plVar7;
    *plVar7 = (longlong)plVar7;
    plVar7[2] = (longlong)plVar7;
    param_1[1] = 0;
    return param_3;
  }
  do {
    if (param_2 == param_3) {
      return param_3;
    }
    plVar7 = (longlong *)param_2[2];
    if (*(char *)((longlong)plVar7 + 0x19) == '\0') {
      cVar3 = *(char *)(*plVar7 + 0x19);
      plVar8 = plVar7;
      plVar5 = (longlong *)*plVar7;
      while (cVar3 == '\0') {
        cVar3 = *(char *)(*plVar5 + 0x19);
        plVar8 = plVar5;
        plVar5 = (longlong *)*plVar5;
      }
      plVar7 = (longlong *)*plVar7;
      cVar3 = *(char *)((longlong)plVar7 + 0x19);
      while (cVar3 == '\0') {
        plVar7 = (longlong *)*plVar7;
        cVar3 = *(char *)((longlong)plVar7 + 0x19);
      }
    }
    else {
      cVar3 = *(char *)(param_2[1] + 0x19);
      plVar5 = (longlong *)param_2[1];
      plVar7 = param_2;
      while ((plVar8 = plVar5, cVar3 == '\0' && (plVar7 == (longlong *)plVar8[2]))) {
        cVar3 = *(char *)(plVar8[1] + 0x19);
        plVar5 = (longlong *)plVar8[1];
        plVar7 = plVar8;
      }
      if (*(char *)(param_2[1] + 0x19) == '\0') {
        plVar7 = (longlong *)param_2[1];
        do {
          if (param_2 != (longlong *)plVar7[2]) break;
          plVar5 = plVar7 + 1;
          param_2 = plVar7;
          plVar7 = (longlong *)*plVar5;
        } while (*(char *)(*plVar5 + 0x19) == '\0');
      }
    }
    lVar6 = FUN_140008120(param_1);
    plVar7 = *(longlong **)(lVar6 + 0x30);
    if (plVar7 != (longlong *)0x0) {
      LOCK();
      plVar5 = plVar7 + 1;
      lVar4 = *plVar5;
      *(int *)plVar5 = (int)*plVar5 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*plVar7)(plVar7);
        LOCK();
        piVar1 = (int *)((longlong)plVar7 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          (**(code **)(*plVar7 + 8))(plVar7);
        }
      }
    }
    FUN_140004c40(lVar6,0x38);
    param_2 = plVar8;
  } while( true );
}


