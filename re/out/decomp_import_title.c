=== FUN_1400d3270 1400d3270

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400d3270(longlong param_1,undefined8 param_2,longlong *param_3)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  undefined8 *puVar4;
  undefined8 uVar5;
  undefined8 uVar6;
  longlong lVar7;
  bool bVar8;
  undefined1 auStack_6b8 [32];
  undefined4 local_698;
  undefined4 local_690;
  longlong local_678;
  longlong local_670;
  longlong local_668;
  undefined8 *local_660;
  undefined4 local_658;
  undefined8 local_654;
  undefined4 local_64c;
  undefined2 local_648;
  undefined8 local_646;
  undefined1 local_638 [472];
  longlong local_460 [3];
  char local_447;
  undefined8 local_444;
  undefined4 local_43c;
  byte local_418;
  int local_414;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_6b8;
  if (*(int *)(*(longlong *)(param_1 + 0x180) + 4) != 1) {
    if (DAT_140406704 == 0) {
      FUN_1402d2e00(local_638,0,0x5e8);
      plVar3 = (longlong *)FUN_140101490();
      if (plVar3 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
        FUN_140005e10(0x80004005);
      }
      puVar4 = (undefined8 *)(**(code **)(*plVar3 + 0x18))(plVar3);
      local_660 = puVar4 + 3;
      plVar3 = (longlong *)FUN_140101490();
      if (plVar3 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
        FUN_140005e10(0x80004005);
      }
      local_678 = (**(code **)(*plVar3 + 0x18))(plVar3);
      local_678 = local_678 + 0x18;
      FUN_140005a10(&local_678,0,0);
      uVar5 = FUN_1400c0ae0();
      uVar6 = FUN_1400c0ae0();
      local_690 = 0x11;
      local_698 = 0x1010;
      FUN_1400a3290(local_638,uVar6,uVar5,&local_678);
      LOCK();
      piVar1 = (int *)(local_670 + -8);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 < 2) {
        (**(code **)(**(longlong **)(local_670 + -0x18) + 8))();
      }
      LOCK();
      piVar1 = (int *)(local_668 + -8);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 < 2) {
        (**(code **)(**(longlong **)(local_668 + -0x18) + 8))();
      }
      LOCK();
      piVar1 = (int *)(local_678 + -8);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 < 2) {
        (**(code **)(**(longlong **)(local_678 + -0x18) + 8))();
      }
      LOCK();
      piVar1 = (int *)(puVar4 + 2);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 < 2) {
        (**(code **)(*(longlong *)*puVar4 + 8))((longlong *)*puVar4,puVar4);
      }
      local_460[1] = 0xfffd;
      lVar7 = *param_3;
      plVar3 = (longlong *)(local_460[0] + -0x18);
      if ((longlong *)(lVar7 + -0x18) != plVar3) {
        if ((*(int *)(local_460[0] + -8) < 0) || (*(longlong *)(lVar7 + -0x18) != *plVar3)) {
          FUN_140005a10(local_460,lVar7,*(undefined4 *)(lVar7 + -0x10));
        }
        else {
          lVar7 = FUN_140008cf0();
          LOCK();
          piVar1 = (int *)(local_460[0] + -8);
          iVar2 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar2 < 2) {
            (**(code **)(*(longlong *)*plVar3 + 8))((longlong *)*plVar3,plVar3);
          }
          local_460[0] = lVar7 + 0x18;
        }
      }
      local_444 = 0;
      local_43c = 0;
      uVar5 = FUN_1400c0ae0();
      FUN_1400bc9f0(local_638,6,uVar5);
      LOCK();
      piVar1 = (int *)(local_678 + -8);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 < 2) {
        (**(code **)(**(longlong **)(local_678 + -0x18) + 8))();
      }
      uVar5 = FUN_1400c0ae0();
      FUN_1400bc9f0(local_638,7,uVar5);
      LOCK();
      piVar1 = (int *)(local_678 + -8);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 < 2) {
        (**(code **)(**(longlong **)(local_678 + -0x18) + 8))();
      }
      plVar3 = (longlong *)FUN_1400c0ae0();
      lVar7 = *plVar3;
      plVar3 = (longlong *)(local_460[2] + -0x18);
      if ((longlong *)(lVar7 + -0x18) != plVar3) {
        if ((*(int *)(local_460[2] + -8) < 0) || (*(longlong *)(lVar7 + -0x18) != *plVar3)) {
          FUN_140005a10(local_460 + 2,lVar7,*(undefined4 *)(lVar7 + -0x10));
        }
        else {
          lVar7 = FUN_140008cf0();
          LOCK();
          piVar1 = (int *)(local_460[2] + -8);
          iVar2 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar2 < 2) {
            (**(code **)(*(longlong *)*plVar3 + 8))((longlong *)*plVar3,plVar3);
          }
          local_460[2] = lVar7 + 0x18;
        }
      }
      LOCK();
      piVar1 = (int *)(local_678 + -8);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 < 2) {
        (**(code **)(**(longlong **)(local_678 + -0x18) + 8))();
      }
      local_447 = '\0';
      local_654 = 0;
      local_64c = 0x12c0000;
      local_646 = 0;
      local_658 = 0x80c00080;
      if ((local_418 & 8) != 0) {
        local_658 = 0x80c80080;
      }
      local_648 = 0x96;
      FUN_1400ffad4(local_638,&local_658,param_2);
      iVar2 = FUN_1400ff748(local_638);
      bVar8 = local_447 != '\0';
      local_414 = iVar2;
      FUN_1400a3580(local_638);
      if (iVar2 != 6) {
        if (iVar2 != 7) {
          return;
        }
        if (bVar8) {
          DAT_140406704 = 2;
          return;
        }
        return;
      }
      if (bVar8) {
        DAT_140406704 = 1;
      }
    }
    else if (DAT_140406704 != 1) {
      return;
    }
    *(undefined4 *)(*(longlong *)(param_1 + 0x180) + 4) = 1;
  }
  return;
}


