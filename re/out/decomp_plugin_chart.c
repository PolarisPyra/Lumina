=== FUN_1400d8640 1400d8640

undefined8 FUN_1400d8640(undefined8 *param_1,longlong *param_2,undefined8 *param_3)

{
  if (param_3 == (undefined8 *)0x0) {
    return 0;
  }
  if ((*param_2 == DAT_140349030) || (*param_2 == DAT_140348fe0)) {
    *param_3 = param_1;
    (**(code **)*param_1)();
  }
  return 1;
}


=== FUN_1400d8680 1400d8680

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined4 FUN_1400d8680(longlong param_1,longlong param_2)

{
  int *piVar1;
  int iVar2;
  undefined4 uVar3;
  longlong *plVar4;
  longlong lVar5;
  longlong *plVar6;
  undefined1 auStack_48 [32];
  longlong local_28;
  longlong *plStack_20;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_48;
  if (param_2 == 0) {
    uVar3 = 0;
  }
  else {
    local_28 = 0;
    plStack_20 = (longlong *)0x0;
    FUN_14004cee0(&local_28);
    lVar5 = *(longlong *)(*(longlong *)(param_1 + 8) + 0x180);
    iVar2 = *(int *)(lVar5 + 0x418) + 1;
    *(int *)(lVar5 + 0x418) = iVar2;
    *(int *)(local_28 + 0x20) = iVar2;
    plVar6 = *(longlong **)(local_28 + 0x60);
    plVar4 = *(longlong **)(local_28 + 0x58);
    if (plVar4 != plVar6) {
      do {
        *(int *)(lVar5 + 0x418) = *(int *)(lVar5 + 0x418) + 1;
        *(undefined4 *)(*plVar4 + 0x20) = *(undefined4 *)(lVar5 + 0x418);
        FUN_14004a8b0(lVar5,plVar4);
        plVar4 = plVar4 + 2;
      } while (plVar4 != plVar6);
    }
    uVar3 = FUN_1400d6270(*(undefined8 *)(param_1 + 8),&local_28,param_2);
    plVar6 = plStack_20;
    if (plStack_20 != (longlong *)0x0) {
      LOCK();
      plVar4 = plStack_20 + 1;
      lVar5 = *plVar4;
      *(int *)plVar4 = (int)*plVar4 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plStack_20)(plStack_20);
        LOCK();
        piVar1 = (int *)((longlong)plVar6 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          (**(code **)(*plVar6 + 8))(plVar6);
        }
      }
    }
  }
  return uVar3;
}


=== FUN_1400d8790 1400d8790

longlong FUN_1400d8790(longlong param_1)

{
  longlong lVar1;
  
  lVar1 = *(longlong *)(*(longlong *)(param_1 + 8) + 0x180);
  return *(longlong *)(lVar1 + 0x330) - *(longlong *)(lVar1 + 0x328) >> 4;
}


=== FUN_1400d87b0 1400d87b0

undefined8 FUN_1400d87b0(longlong param_1,int param_2,longlong param_3)

{
  longlong lVar1;
  longlong lVar2;
  undefined8 uVar3;
  
  if (param_3 != 0) {
    lVar1 = *(longlong *)(*(longlong *)(param_1 + 8) + 0x180);
    lVar2 = *(longlong *)(lVar1 + 0x328);
    if ((ulonglong)(longlong)param_2 < (ulonglong)(*(longlong *)(lVar1 + 0x330) - lVar2 >> 4)) {
      uVar3 = FUN_1400d6270(*(longlong *)(param_1 + 8),(longlong)param_2 * 0x10 + lVar2);
      return uVar3;
    }
  }
  return 0;
}


=== FUN_1400d87f0 1400d87f0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400d87f0(longlong param_1,longlong *param_2)

{
  longlong *plVar1;
  int *piVar2;
  longlong *plVar3;
  undefined8 uVar4;
  undefined8 *puVar5;
  longlong lVar6;
  char cVar7;
  int iVar8;
  undefined8 uVar9;
  undefined8 uVar10;
  longlong *plVar11;
  undefined1 auStack_78 [32];
  longlong *local_58;
  longlong *local_50;
  longlong *local_48;
  longlong *local_40;
  longlong *plStack_38;
  ulonglong local_30;
  
  local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_78;
  uVar10 = 0;
  local_48 = (longlong *)0x0;
  iVar8 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140348fa0,&local_48);
  if (iVar8 != 0) {
    uVar4 = *(undefined8 *)(*(longlong *)(param_1 + 8) + 0x180);
    uVar9 = (**(code **)(*local_48 + 0x88))(local_48,&local_40);
    cVar7 = FUN_140048150(uVar4,uVar9);
    plVar11 = plStack_38;
    if (plStack_38 != (longlong *)0x0) {
      LOCK();
      plVar1 = plStack_38 + 1;
      lVar6 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plStack_38)(plStack_38);
        LOCK();
        piVar2 = (int *)((longlong)plVar11 + 0xc);
        iVar8 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar8 == 1) {
          (**(code **)(*plVar11 + 8))(plVar11);
        }
      }
    }
    if (cVar7 != '\0') {
      local_58 = (longlong *)FUN_1400f3188(0x40);
      if (local_58 == (longlong *)0x0) {
        plVar11 = (longlong *)0x0;
      }
      else {
        *local_58 = 0;
        local_58[1] = 0;
        *(undefined4 *)(local_58 + 1) = 1;
        *(undefined4 *)((longlong)local_58 + 0xc) = 1;
        *local_58 = (longlong)std::_Ref_count_obj2<UndoActionNoteInsert>::vftable;
        local_58[2] = 0;
        local_58[3] = 0;
        local_58[4] = 0;
        local_58[5] = 0;
        local_58[6] = 0;
        local_58[7] = 0;
        *(undefined1 *)(local_58 + 3) = 0;
        local_58[2] = (longlong)UndoActionNoteInsert::vftable;
        local_58[4] = 0;
        local_58[5] = 0;
        local_58[6] = 0;
        local_58[7] = 0;
        plVar11 = local_58;
      }
      plVar1 = plVar11 + 2;
      local_40 = plVar1;
      plStack_38 = plVar11;
      uVar10 = (**(code **)(*local_48 + 0x88))(local_48,&local_58);
      FUN_1400f01f0(plVar1,uVar10);
      if (local_50 != (longlong *)0x0) {
        LOCK();
        plVar3 = local_50 + 1;
        lVar6 = *plVar3;
        *(int *)plVar3 = (int)*plVar3 + -1;
        UNLOCK();
        if ((int)lVar6 == 1) {
          (**(code **)*local_50)(local_50);
          LOCK();
          piVar2 = (int *)((longlong)local_50 + 0xc);
          iVar8 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar8 == 1) {
            (**(code **)(*local_50 + 8))(local_50);
          }
        }
      }
      lVar6 = *(longlong *)(*(longlong *)(param_1 + 8) + 400);
      if (plVar11 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar11 + 1) = (int)plVar11[1] + 1;
        UNLOCK();
      }
      local_58 = plVar1;
      local_50 = plVar11;
      if (((plVar1 != (longlong *)0x0) && (0 < *(int *)(lVar6 + 0x10))) &&
         ((char)plVar11[3] == '\0')) {
        *(undefined1 *)(plVar11 + 3) = 1;
        puVar5 = *(undefined8 **)(lVar6 + 0x30);
        if (puVar5 == *(undefined8 **)(lVar6 + 0x38)) {
          FUN_140020c00(lVar6 + 0x28,puVar5,&local_58);
        }
        else {
          *puVar5 = 0;
          puVar5[1] = 0;
          if (plVar11 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar11 + 1) = (int)plVar11[1] + 1;
            UNLOCK();
          }
          *puVar5 = plVar1;
          puVar5[1] = plVar11;
          *(longlong *)(lVar6 + 0x30) = *(longlong *)(lVar6 + 0x30) + 0x10;
        }
      }
      plVar1 = local_50;
      if (local_50 != (longlong *)0x0) {
        LOCK();
        plVar3 = local_50 + 1;
        lVar6 = *plVar3;
        *(int *)plVar3 = (int)*plVar3 + -1;
        UNLOCK();
        if ((int)lVar6 == 1) {
          (**(code **)*local_50)(local_50);
          LOCK();
          piVar2 = (int *)((longlong)plVar1 + 0xc);
          iVar8 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar8 == 1) {
            (**(code **)(*plVar1 + 8))(plVar1);
          }
        }
      }
      if (plVar11 != (longlong *)0x0) {
        LOCK();
        plVar1 = plVar11 + 1;
        lVar6 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar6 == 1) {
          (**(code **)*plVar11)(plVar11);
          LOCK();
          piVar2 = (int *)((longlong)plVar11 + 0xc);
          iVar8 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar8 == 1) {
            (**(code **)(*plVar11 + 8))(plVar11);
          }
        }
      }
      uVar10 = 1;
    }
  }
  if (local_48 != (longlong *)0x0) {
    (**(code **)(*local_48 + 8))();
  }
  return uVar10;
}


=== FUN_1400d8a80 1400d8a80

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined1 FUN_1400d8a80(longlong param_1,longlong *param_2)

{
  longlong *plVar1;
  longlong *plVar2;
  int *piVar3;
  longlong lVar4;
  undefined8 *puVar5;
  undefined1 uVar6;
  int iVar7;
  undefined8 uVar8;
  undefined8 *puVar9;
  longlong *plVar10;
  undefined8 *puVar11;
  undefined1 auStack_b8 [32];
  longlong *local_98;
  longlong *local_90;
  undefined8 *local_88;
  undefined8 *puStack_80;
  undefined8 local_78;
  longlong *local_70;
  undefined8 *local_68;
  undefined8 *puStack_60;
  undefined8 local_58;
  longlong *local_50;
  longlong *plStack_48;
  ulonglong local_40;
  
  local_40 = DAT_1403f19c0 ^ (ulonglong)auStack_b8;
  uVar6 = 0;
  local_70 = (longlong *)0x0;
  iVar7 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140348fa0,&local_70);
  if (iVar7 != 0) {
    local_98 = (longlong *)FUN_1400f3188(0x40);
    if (local_98 == (longlong *)0x0) {
      plVar10 = (longlong *)0x0;
    }
    else {
      *local_98 = 0;
      local_98[1] = 0;
      *(undefined4 *)(local_98 + 1) = 1;
      *(undefined4 *)((longlong)local_98 + 0xc) = 1;
      *local_98 = (longlong)std::_Ref_count_obj2<UndoActionNoteDelete>::vftable;
      local_98[2] = 0;
      local_98[3] = 0;
      local_98[4] = 0;
      local_98[5] = 0;
      local_98[6] = 0;
      local_98[7] = 0;
      *(undefined1 *)(local_98 + 3) = 0;
      local_98[4] = 0;
      local_98[5] = 0;
      local_98[6] = 0;
      local_98[7] = 0;
      local_98[2] = (longlong)UndoActionNoteDelete::vftable;
      plVar10 = local_98;
    }
    plVar1 = plVar10 + 2;
    local_50 = plVar1;
    plStack_48 = plVar10;
    uVar8 = (**(code **)(*local_70 + 0x88))(local_70,&local_98);
    FUN_1400f01f0(plVar1,uVar8);
    if (local_90 != (longlong *)0x0) {
      LOCK();
      plVar2 = local_90 + 1;
      lVar4 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*local_90)(local_90);
        LOCK();
        piVar3 = (int *)((longlong)local_90 + 0xc);
        iVar7 = *piVar3;
        *piVar3 = *piVar3 + -1;
        UNLOCK();
        if (iVar7 == 1) {
          (**(code **)(*local_90 + 8))(local_90);
        }
      }
    }
    lVar4 = *(longlong *)(*(longlong *)(param_1 + 8) + 400);
    if (plVar10 != (longlong *)0x0) {
      LOCK();
      *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
      UNLOCK();
    }
    local_98 = plVar1;
    local_90 = plVar10;
    if (((plVar1 != (longlong *)0x0) && (0 < *(int *)(lVar4 + 0x10))) && ((char)plVar10[3] == '\0'))
    {
      *(undefined1 *)(plVar10 + 3) = 1;
      puVar11 = *(undefined8 **)(lVar4 + 0x30);
      if (puVar11 == *(undefined8 **)(lVar4 + 0x38)) {
        FUN_140020c00(lVar4 + 0x28,puVar11,&local_98);
      }
      else {
        *puVar11 = 0;
        puVar11[1] = 0;
        if (plVar10 != (longlong *)0x0) {
          LOCK();
          *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
          UNLOCK();
        }
        *puVar11 = plVar1;
        puVar11[1] = plVar10;
        *(longlong *)(lVar4 + 0x30) = *(longlong *)(lVar4 + 0x30) + 0x10;
      }
    }
    plVar1 = local_90;
    if (local_90 != (longlong *)0x0) {
      LOCK();
      plVar2 = local_90 + 1;
      lVar4 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*local_90)(local_90);
        LOCK();
        piVar3 = (int *)((longlong)plVar1 + 0xc);
        iVar7 = *piVar3;
        *piVar3 = *piVar3 + -1;
        UNLOCK();
        if (iVar7 == 1) {
          (**(code **)(*plVar1 + 8))(plVar1);
        }
      }
    }
    local_68 = (undefined8 *)0x0;
    puStack_60 = (undefined8 *)0x0;
    local_58 = 0;
    (**(code **)(*local_70 + 0x88))(local_70,&local_98);
    local_68 = (undefined8 *)0x0;
    puStack_60 = (undefined8 *)0x0;
    local_58 = 0;
    FUN_1400adcc0(&local_68,1);
    *local_68 = 0;
    local_68[1] = 0;
    if (local_90 != (longlong *)0x0) {
      LOCK();
      *(int *)(local_90 + 1) = (int)local_90[1] + 1;
      UNLOCK();
    }
    *local_68 = local_98;
    local_68[1] = local_90;
    puStack_60 = local_68 + 2;
    _eh_vector_destructor_iterator_(&local_98,0x10,1,FUN_1400048c0);
    puVar5 = puStack_60;
    puVar11 = local_68;
    uVar8 = *(undefined8 *)(param_1 + 8);
    local_88 = (undefined8 *)0x0;
    puStack_80 = (undefined8 *)0x0;
    local_78 = 0;
    if ((longlong)puStack_60 - (longlong)local_68 >> 4 != 0) {
      FUN_1400adcc0(&local_88);
      puVar9 = local_88;
      for (; puVar11 != puVar5; puVar11 = puVar11 + 2) {
        *puVar9 = 0;
        puVar9[1] = 0;
        if (puVar11[1] != 0) {
          LOCK();
          piVar3 = (int *)(puVar11[1] + 8);
          *piVar3 = *piVar3 + 1;
          UNLOCK();
        }
        *puVar9 = *puVar11;
        puVar9[1] = puVar11[1];
        puVar9 = puVar9 + 2;
      }
      FUN_140020260(puVar9,puVar9);
      puStack_80 = puVar9;
    }
    uVar6 = FUN_1400c5f30(uVar8,&local_88);
    FUN_1400200e0(&local_88);
    FUN_1400201d0(&local_68);
    if (plVar10 != (longlong *)0x0) {
      LOCK();
      plVar1 = plVar10 + 1;
      lVar4 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*plVar10)(plVar10);
        LOCK();
        piVar3 = (int *)((longlong)plVar10 + 0xc);
        iVar7 = *piVar3;
        *piVar3 = *piVar3 + -1;
        UNLOCK();
        if (iVar7 == 1) {
          (**(code **)(*plVar10 + 8))(plVar10);
        }
      }
    }
  }
  if (local_70 != (longlong *)0x0) {
    (**(code **)(*local_70 + 8))();
  }
  return uVar6;
}


=== FUN_1400d8dd0 1400d8dd0

void FUN_1400d8dd0(longlong param_1)

{
  FUN_140048200(*(undefined8 *)(*(longlong *)(param_1 + 8) + 0x180));
  return;
}


=== FUN_1400d8de0 1400d8de0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined4 FUN_1400d8de0(longlong param_1,longlong *param_2,longlong param_3)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  undefined4 uVar6;
  undefined1 auStack_48 [32];
  longlong local_28;
  longlong *plStack_20;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_48;
  if (param_3 == 0) {
LAB_1400d8f98:
    uVar6 = 0;
  }
  else {
    lVar4 = *param_2;
    if (lVar4 == DAT_140349020) {
      local_28 = 0;
      plStack_20 = (longlong *)0x0;
      FUN_1400e6770(&local_28);
      lVar4 = *(longlong *)(*(longlong *)(param_1 + 8) + 0x180);
      piVar2 = (int *)(lVar4 + 0x418);
      *piVar2 = *piVar2 + 1;
      *(undefined4 *)(local_28 + 8) = *(undefined4 *)(lVar4 + 0x418);
      uVar6 = FUN_1400d6b40(*(undefined8 *)(param_1 + 8),&local_28,param_3);
    }
    else if (lVar4 == DAT_140348ff0) {
      local_28 = 0;
      plStack_20 = (longlong *)0x0;
      FUN_1400e68b0(&local_28);
      lVar4 = *(longlong *)(*(longlong *)(param_1 + 8) + 0x180);
      piVar2 = (int *)(lVar4 + 0x418);
      *piVar2 = *piVar2 + 1;
      *(undefined4 *)(local_28 + 8) = *(undefined4 *)(lVar4 + 0x418);
      uVar6 = FUN_1400d73f0(*(undefined8 *)(param_1 + 8),&local_28,param_3);
    }
    else if (lVar4 == DAT_140349000) {
      local_28 = 0;
      plStack_20 = (longlong *)0x0;
      FUN_1400e69f0(&local_28);
      lVar4 = *(longlong *)(*(longlong *)(param_1 + 8) + 0x180);
      piVar2 = (int *)(lVar4 + 0x418);
      *piVar2 = *piVar2 + 1;
      *(undefined4 *)(local_28 + 8) = *(undefined4 *)(lVar4 + 0x418);
      uVar6 = FUN_1400d7c80(*(undefined8 *)(param_1 + 8),&local_28,param_3);
    }
    else {
      if (lVar4 != DAT_140348fd0) goto LAB_1400d8f98;
      local_28 = 0;
      plStack_20 = (longlong *)0x0;
      FUN_1400e6b30(&local_28);
      lVar4 = *(longlong *)(*(longlong *)(param_1 + 8) + 0x180);
      piVar2 = (int *)(lVar4 + 0x418);
      *piVar2 = *piVar2 + 1;
      *(undefined4 *)(local_28 + 8) = *(undefined4 *)(lVar4 + 0x418);
      uVar6 = FUN_1400d8540(*(undefined8 *)(param_1 + 8),&local_28,param_3);
    }
    plVar5 = plStack_20;
    if (plStack_20 != (longlong *)0x0) {
      LOCK();
      plVar1 = plStack_20 + 1;
      lVar4 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*plStack_20)(plStack_20);
        LOCK();
        piVar2 = (int *)((longlong)plVar5 + 0xc);
        iVar3 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar5 + 8))(plVar5);
        }
      }
    }
  }
  return uVar6;
}


=== FUN_1400d8fc0 1400d8fc0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400d8fc0(longlong param_1,longlong *param_2)

{
  int *piVar1;
  longlong *plVar2;
  longlong *plVar3;
  longlong *plVar4;
  longlong lVar5;
  int iVar6;
  undefined8 *puVar7;
  longlong *plVar8;
  undefined8 uVar9;
  longlong *plVar10;
  undefined1 auStack_b8 [32];
  undefined4 local_98;
  longlong *local_88;
  longlong *local_80;
  longlong local_78;
  longlong *plStack_70;
  longlong *local_68;
  longlong *local_60;
  longlong *plStack_58;
  longlong *local_50;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_b8;
  uVar9 = 0;
  if (param_2 == (longlong *)0x0) {
    return 0;
  }
  local_50 = (longlong *)0x0;
  iVar6 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140348f90,&local_50);
  if (iVar6 == 0) goto LAB_1400d998e;
  local_68 = (longlong *)0x0;
  iVar6 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140349020,&local_68);
  if (iVar6 == 0) {
    iVar6 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140348ff0,&local_68);
    if (iVar6 != 0) {
      local_78 = 0;
      plStack_70 = (longlong *)0x0;
      puVar7 = (undefined8 *)(**(code **)(*local_68 + 0x40))(local_68,&local_60);
      local_98 = 0;
      local_78 = FUN_1402cebe8(*puVar7,0,&ChuniChartObject::RTTI_Type_Descriptor,
                               &ChuniChartEventNoteSpeedModifier::RTTI_Type_Descriptor);
      if (local_78 == 0) {
        local_78 = 0;
        plStack_70 = (longlong *)0x0;
      }
      else {
        plStack_70 = (longlong *)puVar7[1];
        *puVar7 = 0;
        puVar7[1] = 0;
      }
      if (plStack_58 != (longlong *)0x0) {
        LOCK();
        plVar10 = plStack_58 + 1;
        lVar5 = *plVar10;
        *(int *)plVar10 = (int)*plVar10 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*plStack_58)(plStack_58);
          LOCK();
          piVar1 = (int *)((longlong)plStack_58 + 0xc);
          iVar6 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plStack_58 + 8))(plStack_58);
          }
        }
      }
      FUN_140048650(*(undefined8 *)(*(longlong *)(param_1 + 8) + 0x180),&local_78);
      local_88 = (longlong *)FUN_1400f3188(0x30);
      plVar10 = plStack_70;
      if (local_88 == (longlong *)0x0) {
        plVar8 = (longlong *)0x0;
      }
      else {
        *local_88 = 0;
        local_88[1] = 0;
        *(undefined4 *)(local_88 + 1) = 1;
        *(undefined4 *)((longlong)local_88 + 0xc) = 1;
        *local_88 = (longlong)
                    std::_Ref_count_obj2<UndoActionEventInsert<ChuniChartEventNoteSpeedModifier>_>::
                    vftable;
        local_88[2] = 0;
        local_88[3] = 0;
        local_88[4] = 0;
        local_88[5] = 0;
        *(undefined1 *)(local_88 + 3) = 0;
        local_88[2] = (longlong)UndoActionEventInsert<ChuniChartEventNoteSpeedModifier>::vftable;
        local_88[4] = 0;
        local_88[5] = 0;
        plVar8 = local_88;
      }
      plVar2 = plVar8 + 2;
      if (plStack_70 != (longlong *)0x0) {
        LOCK();
        *(int *)(plStack_70 + 1) = (int)plStack_70[1] + 1;
        UNLOCK();
      }
      plVar8[4] = local_78;
      plVar4 = (longlong *)plVar8[5];
      plVar8[5] = (longlong)plStack_70;
      local_60 = plVar2;
      plStack_58 = plVar8;
      if (plVar4 != (longlong *)0x0) {
        LOCK();
        plVar3 = plVar4 + 1;
        lVar5 = *plVar3;
        *(int *)plVar3 = (int)*plVar3 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*plVar4)(plVar4);
          LOCK();
          piVar1 = (int *)((longlong)plVar4 + 0xc);
          iVar6 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plVar4 + 8))(plVar4);
          }
        }
      }
      lVar5 = *(longlong *)(*(longlong *)(param_1 + 8) + 400);
      if (plVar8 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
        UNLOCK();
      }
      local_88 = plVar2;
      local_80 = plVar8;
      if (((plVar2 != (longlong *)0x0) && (0 < *(int *)(lVar5 + 0x10))) && ((char)plVar8[3] == '\0')
         ) {
        *(undefined1 *)(plVar8 + 3) = 1;
        puVar7 = *(undefined8 **)(lVar5 + 0x30);
        if (puVar7 == *(undefined8 **)(lVar5 + 0x38)) {
          FUN_140020c00(lVar5 + 0x28,puVar7,&local_88);
        }
        else {
          *puVar7 = 0;
          puVar7[1] = 0;
          if (plVar8 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
            UNLOCK();
          }
          *puVar7 = plVar2;
          puVar7[1] = plVar8;
          *(longlong *)(lVar5 + 0x30) = *(longlong *)(lVar5 + 0x30) + 0x10;
        }
      }
      plVar2 = local_80;
      if (local_80 != (longlong *)0x0) {
        LOCK();
        plVar4 = local_80 + 1;
        lVar5 = *plVar4;
        *(int *)plVar4 = (int)*plVar4 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*local_80)(local_80);
          LOCK();
          piVar1 = (int *)((longlong)plVar2 + 0xc);
          iVar6 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plVar2 + 8))(plVar2);
          }
        }
      }
      if (plVar8 != (longlong *)0x0) {
        LOCK();
        plVar2 = plVar8 + 1;
        lVar5 = *plVar2;
        *(int *)plVar2 = (int)*plVar2 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*plVar8)(plVar8);
          LOCK();
          piVar1 = (int *)((longlong)plVar8 + 0xc);
          iVar6 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plVar8 + 8))(plVar8);
          }
        }
      }
      goto LAB_1400d994b;
    }
    iVar6 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140349000,&local_68);
    if (iVar6 != 0) {
      local_78 = 0;
      plStack_70 = (longlong *)0x0;
      puVar7 = (undefined8 *)(**(code **)(*local_68 + 0x40))(local_68,&local_60);
      local_98 = 0;
      local_78 = FUN_1402cebe8(*puVar7,0,&ChuniChartObject::RTTI_Type_Descriptor,
                               &ChuniChartEventBPMChange::RTTI_Type_Descriptor);
      if (local_78 == 0) {
        local_78 = 0;
        plStack_70 = (longlong *)0x0;
      }
      else {
        plStack_70 = (longlong *)puVar7[1];
        *puVar7 = 0;
        puVar7[1] = 0;
      }
      if (plStack_58 != (longlong *)0x0) {
        LOCK();
        plVar10 = plStack_58 + 1;
        lVar5 = *plVar10;
        *(int *)plVar10 = (int)*plVar10 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*plStack_58)(plStack_58);
          LOCK();
          piVar1 = (int *)((longlong)plStack_58 + 0xc);
          iVar6 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plStack_58 + 8))(plStack_58);
          }
        }
      }
      FUN_140048430(*(undefined8 *)(*(longlong *)(param_1 + 8) + 0x180),&local_78);
      local_88 = (longlong *)FUN_1400f3188(0x30);
      plVar10 = plStack_70;
      if (local_88 == (longlong *)0x0) {
        plVar8 = (longlong *)0x0;
      }
      else {
        *local_88 = 0;
        local_88[1] = 0;
        *(undefined4 *)(local_88 + 1) = 1;
        *(undefined4 *)((longlong)local_88 + 0xc) = 1;
        *local_88 = (longlong)
                    std::_Ref_count_obj2<UndoActionEventInsert<ChuniChartEventBPMChange>_>::vftable;
        local_88[2] = 0;
        local_88[3] = 0;
        local_88[4] = 0;
        local_88[5] = 0;
        *(undefined1 *)(local_88 + 3) = 0;
        local_88[2] = (longlong)UndoActionEventInsert<ChuniChartEventBPMChange>::vftable;
        local_88[4] = 0;
        local_88[5] = 0;
        plVar8 = local_88;
      }
      plVar2 = plVar8 + 2;
      if (plStack_70 != (longlong *)0x0) {
        LOCK();
        *(int *)(plStack_70 + 1) = (int)plStack_70[1] + 1;
        UNLOCK();
      }
      plVar8[4] = local_78;
      plVar4 = (longlong *)plVar8[5];
      plVar8[5] = (longlong)plStack_70;
      local_60 = plVar2;
      plStack_58 = plVar8;
      if (plVar4 != (longlong *)0x0) {
        LOCK();
        plVar3 = plVar4 + 1;
        lVar5 = *plVar3;
        *(int *)plVar3 = (int)*plVar3 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*plVar4)(plVar4);
          LOCK();
          piVar1 = (int *)((longlong)plVar4 + 0xc);
          iVar6 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plVar4 + 8))(plVar4);
          }
        }
      }
      lVar5 = *(longlong *)(*(longlong *)(param_1 + 8) + 400);
      if (plVar8 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
        UNLOCK();
      }
      local_88 = plVar2;
      local_80 = plVar8;
      if (((plVar2 != (longlong *)0x0) && (0 < *(int *)(lVar5 + 0x10))) && ((char)plVar8[3] == '\0')
         ) {
        *(undefined1 *)(plVar8 + 3) = 1;
        puVar7 = *(undefined8 **)(lVar5 + 0x30);
        if (puVar7 == *(undefined8 **)(lVar5 + 0x38)) {
          FUN_140020c00(lVar5 + 0x28,puVar7,&local_88);
        }
        else {
          *puVar7 = 0;
          puVar7[1] = 0;
          if (plVar8 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
            UNLOCK();
          }
          *puVar7 = plVar2;
          puVar7[1] = plVar8;
          *(longlong *)(lVar5 + 0x30) = *(longlong *)(lVar5 + 0x30) + 0x10;
        }
      }
      plVar2 = local_80;
      if (local_80 != (longlong *)0x0) {
        LOCK();
        plVar4 = local_80 + 1;
        lVar5 = *plVar4;
        *(int *)plVar4 = (int)*plVar4 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*local_80)(local_80);
          LOCK();
          piVar1 = (int *)((longlong)plVar2 + 0xc);
          iVar6 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plVar2 + 8))(plVar2);
          }
        }
      }
      if (plVar8 != (longlong *)0x0) {
        LOCK();
        plVar2 = plVar8 + 1;
        lVar5 = *plVar2;
        *(int *)plVar2 = (int)*plVar2 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*plVar8)(plVar8);
          LOCK();
          piVar1 = (int *)((longlong)plVar8 + 0xc);
          iVar6 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plVar8 + 8))(plVar8);
          }
        }
      }
      goto LAB_1400d994b;
    }
    iVar6 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140348fd0,&local_68);
    if (iVar6 != 0) {
      local_78 = 0;
      plStack_70 = (longlong *)0x0;
      puVar7 = (undefined8 *)(**(code **)(*local_68 + 0x40))(local_68,&local_60);
      local_98 = 0;
      local_78 = FUN_1402cebe8(*puVar7,0,&ChuniChartObject::RTTI_Type_Descriptor,
                               &ChuniChartEventBeatChange::RTTI_Type_Descriptor);
      if (local_78 == 0) {
        local_78 = 0;
        plStack_70 = (longlong *)0x0;
      }
      else {
        plStack_70 = (longlong *)puVar7[1];
        *puVar7 = 0;
        puVar7[1] = 0;
      }
      if (plStack_58 != (longlong *)0x0) {
        LOCK();
        plVar10 = plStack_58 + 1;
        lVar5 = *plVar10;
        *(int *)plVar10 = (int)*plVar10 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*plStack_58)(plStack_58);
          LOCK();
          piVar1 = (int *)((longlong)plStack_58 + 0xc);
          iVar6 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plStack_58 + 8))(plStack_58);
          }
        }
      }
      FUN_140048540(*(undefined8 *)(*(longlong *)(param_1 + 8) + 0x180),&local_78);
      local_88 = (longlong *)FUN_1400f3188(0x30);
      plVar10 = plStack_70;
      if (local_88 == (longlong *)0x0) {
        plVar8 = (longlong *)0x0;
      }
      else {
        *local_88 = 0;
        local_88[1] = 0;
        *(undefined4 *)(local_88 + 1) = 1;
        *(undefined4 *)((longlong)local_88 + 0xc) = 1;
        *local_88 = (longlong)
                    std::_Ref_count_obj2<UndoActionEventInsert<ChuniChartEventBeatChange>_>::vftable
        ;
        local_88[2] = 0;
        local_88[3] = 0;
        local_88[4] = 0;
        local_88[5] = 0;
        *(undefined1 *)(local_88 + 3) = 0;
        local_88[2] = (longlong)UndoActionEventInsert<ChuniChartEventBeatChange>::vftable;
        local_88[4] = 0;
        local_88[5] = 0;
        plVar8 = local_88;
      }
      plVar2 = plVar8 + 2;
      if (plStack_70 != (longlong *)0x0) {
        LOCK();
        *(int *)(plStack_70 + 1) = (int)plStack_70[1] + 1;
        UNLOCK();
      }
      plVar8[4] = local_78;
      plVar4 = (longlong *)plVar8[5];
      plVar8[5] = (longlong)plStack_70;
      local_60 = plVar2;
      plStack_58 = plVar8;
      if (plVar4 != (longlong *)0x0) {
        LOCK();
        plVar3 = plVar4 + 1;
        lVar5 = *plVar3;
        *(int *)plVar3 = (int)*plVar3 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*plVar4)(plVar4);
          LOCK();
          piVar1 = (int *)((longlong)plVar4 + 0xc);
          iVar6 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plVar4 + 8))(plVar4);
          }
        }
      }
      lVar5 = *(longlong *)(*(longlong *)(param_1 + 8) + 400);
      if (plVar8 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
        UNLOCK();
      }
      local_88 = plVar2;
      local_80 = plVar8;
      if (((plVar2 != (longlong *)0x0) && (0 < *(int *)(lVar5 + 0x10))) && ((char)plVar8[3] == '\0')
         ) {
        *(undefined1 *)(plVar8 + 3) = 1;
        puVar7 = *(undefined8 **)(lVar5 + 0x30);
        if (puVar7 == *(undefined8 **)(lVar5 + 0x38)) {
          FUN_140020c00(lVar5 + 0x28,puVar7,&local_88);
        }
        else {
          *puVar7 = 0;
          puVar7[1] = 0;
          if (plVar8 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
            UNLOCK();
          }
          *puVar7 = plVar2;
          puVar7[1] = plVar8;
          *(longlong *)(lVar5 + 0x30) = *(longlong *)(lVar5 + 0x30) + 0x10;
        }
      }
      plVar2 = local_80;
      if (local_80 != (longlong *)0x0) {
        LOCK();
        plVar4 = local_80 + 1;
        lVar5 = *plVar4;
        *(int *)plVar4 = (int)*plVar4 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*local_80)(local_80);
          LOCK();
          piVar1 = (int *)((longlong)plVar2 + 0xc);
          iVar6 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plVar2 + 8))(plVar2);
          }
        }
      }
      if (plVar8 != (longlong *)0x0) {
        LOCK();
        plVar2 = plVar8 + 1;
        lVar5 = *plVar2;
        *(int *)plVar2 = (int)*plVar2 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*plVar8)(plVar8);
          LOCK();
          piVar1 = (int *)((longlong)plVar8 + 0xc);
          iVar6 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plVar8 + 8))(plVar8);
          }
        }
      }
      goto LAB_1400d994b;
    }
  }
  else {
    local_78 = 0;
    plStack_70 = (longlong *)0x0;
    puVar7 = (undefined8 *)(**(code **)(*local_68 + 0x40))(local_68,&local_60);
    local_98 = 0;
    local_78 = FUN_1402cebe8(*puVar7,0,&ChuniChartObject::RTTI_Type_Descriptor,
                             &ChuniChartEventTimeline::RTTI_Type_Descriptor);
    if (local_78 == 0) {
      local_78 = 0;
      plStack_70 = (longlong *)0x0;
    }
    else {
      plStack_70 = (longlong *)puVar7[1];
      *puVar7 = 0;
      puVar7[1] = 0;
    }
    if (plStack_58 != (longlong *)0x0) {
      LOCK();
      plVar10 = plStack_58 + 1;
      lVar5 = *plVar10;
      *(int *)plVar10 = (int)*plVar10 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plStack_58)(plStack_58);
        LOCK();
        piVar1 = (int *)((longlong)plStack_58 + 0xc);
        iVar6 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar6 == 1) {
          (**(code **)(*plStack_58 + 8))(plStack_58);
        }
      }
    }
    FUN_140048310(*(undefined8 *)(*(longlong *)(param_1 + 8) + 0x180),&local_78);
    local_88 = (longlong *)FUN_1400f3188(0x30);
    plVar10 = plStack_70;
    if (local_88 == (longlong *)0x0) {
      plVar8 = (longlong *)0x0;
    }
    else {
      *local_88 = 0;
      local_88[1] = 0;
      *(undefined4 *)(local_88 + 1) = 1;
      *(undefined4 *)((longlong)local_88 + 0xc) = 1;
      *local_88 = (longlong)
                  std::_Ref_count_obj2<UndoActionEventInsert<ChuniChartEventTimeline>_>::vftable;
      local_88[2] = 0;
      local_88[3] = 0;
      local_88[4] = 0;
      local_88[5] = 0;
      *(undefined1 *)(local_88 + 3) = 0;
      local_88[2] = (longlong)UndoActionEventInsert<ChuniChartEventTimeline>::vftable;
      local_88[4] = 0;
      local_88[5] = 0;
      plVar8 = local_88;
    }
    plVar2 = plVar8 + 2;
    if (plStack_70 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_70 + 1) = (int)plStack_70[1] + 1;
      UNLOCK();
    }
    plVar8[4] = local_78;
    plVar4 = (longlong *)plVar8[5];
    plVar8[5] = (longlong)plStack_70;
    local_60 = plVar2;
    plStack_58 = plVar8;
    if (plVar4 != (longlong *)0x0) {
      LOCK();
      plVar3 = plVar4 + 1;
      lVar5 = *plVar3;
      *(int *)plVar3 = (int)*plVar3 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar4)(plVar4);
        LOCK();
        piVar1 = (int *)((longlong)plVar4 + 0xc);
        iVar6 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar6 == 1) {
          (**(code **)(*plVar4 + 8))(plVar4);
        }
      }
    }
    lVar5 = *(longlong *)(*(longlong *)(param_1 + 8) + 400);
    if (plVar8 != (longlong *)0x0) {
      LOCK();
      *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
      UNLOCK();
    }
    local_88 = plVar2;
    local_80 = plVar8;
    if (((plVar2 != (longlong *)0x0) && (0 < *(int *)(lVar5 + 0x10))) && ((char)plVar8[3] == '\0'))
    {
      *(undefined1 *)(plVar8 + 3) = 1;
      puVar7 = *(undefined8 **)(lVar5 + 0x30);
      if (puVar7 == *(undefined8 **)(lVar5 + 0x38)) {
        FUN_140020c00(lVar5 + 0x28,puVar7,&local_88);
      }
      else {
        *puVar7 = 0;
        puVar7[1] = 0;
        if (plVar8 != (longlong *)0x0) {
          LOCK();
          *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
          UNLOCK();
        }
        *puVar7 = plVar2;
        puVar7[1] = plVar8;
        *(longlong *)(lVar5 + 0x30) = *(longlong *)(lVar5 + 0x30) + 0x10;
      }
    }
    plVar2 = local_80;
    if (local_80 != (longlong *)0x0) {
      LOCK();
      plVar4 = local_80 + 1;
      lVar5 = *plVar4;
      *(int *)plVar4 = (int)*plVar4 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*local_80)(local_80);
        LOCK();
        piVar1 = (int *)((longlong)plVar2 + 0xc);
        iVar6 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar6 == 1) {
          (**(code **)(*plVar2 + 8))(plVar2);
        }
      }
    }
    if (plVar8 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar8 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar8)(plVar8);
        LOCK();
        piVar1 = (int *)((longlong)plVar8 + 0xc);
        iVar6 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar6 == 1) {
          (**(code **)(*plVar8 + 8))(plVar8);
        }
      }
    }
LAB_1400d994b:
    if (plVar10 != (longlong *)0x0) {
      LOCK();
      plVar8 = plVar10 + 1;
      lVar5 = *plVar8;
      *(int *)plVar8 = (int)*plVar8 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar10)(plVar10);
        LOCK();
        piVar1 = (int *)((longlong)plVar10 + 0xc);
        iVar6 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar6 == 1) {
          (**(code **)(*plVar10 + 8))(plVar10);
        }
      }
    }
    uVar9 = 1;
  }
  if (local_68 != (longlong *)0x0) {
    (**(code **)(*local_68 + 8))();
  }
LAB_1400d998e:
  if (local_50 != (longlong *)0x0) {
    (**(code **)(*local_50 + 8))();
  }
  return uVar9;
}


=== FUN_1400d99d0 1400d99d0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400d99d0(longlong param_1,longlong *param_2)

{
  int *piVar1;
  longlong *plVar2;
  longlong *plVar3;
  longlong lVar4;
  int iVar5;
  undefined8 *puVar6;
  longlong *plVar7;
  undefined8 uVar8;
  longlong *plVar9;
  undefined1 auStack_a8 [32];
  undefined4 local_88;
  longlong *local_78;
  longlong *local_70;
  longlong local_68;
  longlong *plStack_60;
  longlong *local_58;
  longlong *local_50;
  longlong *plStack_48;
  longlong *local_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_a8;
  uVar8 = 0;
  if (param_2 == (longlong *)0x0) {
    return 0;
  }
  local_40 = (longlong *)0x0;
  iVar5 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140348f90,&local_40);
  if (iVar5 == 0) goto LAB_1400da4e8;
  local_58 = (longlong *)0x0;
  iVar5 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140349020,&local_58);
  if (iVar5 == 0) {
    iVar5 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140348ff0,&local_58);
    if (iVar5 != 0) {
      local_68 = 0;
      plStack_60 = (longlong *)0x0;
      puVar6 = (undefined8 *)(**(code **)(*local_58 + 0x40))(local_58,&local_50);
      local_88 = 0;
      local_68 = FUN_1402cebe8(*puVar6,0,&ChuniChartObject::RTTI_Type_Descriptor,
                               &ChuniChartEventNoteSpeedModifier::RTTI_Type_Descriptor);
      if (local_68 == 0) {
        local_68 = 0;
        plStack_60 = (longlong *)0x0;
      }
      else {
        plStack_60 = (longlong *)puVar6[1];
        *puVar6 = 0;
        puVar6[1] = 0;
      }
      if (plStack_48 != (longlong *)0x0) {
        LOCK();
        plVar7 = plStack_48 + 1;
        lVar4 = *plVar7;
        *(int *)plVar7 = (int)*plVar7 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*plStack_48)(plStack_48);
          LOCK();
          piVar1 = (int *)((longlong)plStack_48 + 0xc);
          iVar5 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar5 == 1) {
            (**(code **)(*plStack_48 + 8))(plStack_48);
          }
        }
      }
      local_78 = (longlong *)FUN_1400f3188(0x30);
      if (local_78 == (longlong *)0x0) {
        plVar7 = (longlong *)0x0;
      }
      else {
        *local_78 = 0;
        local_78[1] = 0;
        *(undefined4 *)(local_78 + 1) = 1;
        *(undefined4 *)((longlong)local_78 + 0xc) = 1;
        *local_78 = (longlong)
                    std::_Ref_count_obj2<UndoActionEventDelete<ChuniChartEventNoteSpeedModifier>_>::
                    vftable;
        local_78[2] = 0;
        local_78[3] = 0;
        local_78[4] = 0;
        local_78[5] = 0;
        *(undefined1 *)(local_78 + 3) = 0;
        local_78[4] = 0;
        local_78[5] = 0;
        local_78[2] = (longlong)UndoActionEventDelete<ChuniChartEventNoteSpeedModifier>::vftable;
        plVar7 = local_78;
      }
      plVar9 = plVar7 + 2;
      if (plStack_60 != (longlong *)0x0) {
        LOCK();
        *(int *)(plStack_60 + 1) = (int)plStack_60[1] + 1;
        UNLOCK();
      }
      plVar7[4] = local_68;
      plVar3 = (longlong *)plVar7[5];
      plVar7[5] = (longlong)plStack_60;
      local_50 = plVar9;
      plStack_48 = plVar7;
      if (plVar3 != (longlong *)0x0) {
        LOCK();
        plVar2 = plVar3 + 1;
        lVar4 = *plVar2;
        *(int *)plVar2 = (int)*plVar2 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*plVar3)(plVar3);
          LOCK();
          piVar1 = (int *)((longlong)plVar3 + 0xc);
          iVar5 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar5 == 1) {
            (**(code **)(*plVar3 + 8))(plVar3);
          }
        }
      }
      lVar4 = *(longlong *)(*(longlong *)(param_1 + 8) + 400);
      if (plVar7 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
        UNLOCK();
      }
      local_78 = plVar9;
      local_70 = plVar7;
      if (((plVar9 != (longlong *)0x0) && (0 < *(int *)(lVar4 + 0x10))) && ((char)plVar7[3] == '\0')
         ) {
        *(undefined1 *)(plVar7 + 3) = 1;
        puVar6 = *(undefined8 **)(lVar4 + 0x30);
        if (puVar6 == *(undefined8 **)(lVar4 + 0x38)) {
          FUN_140020c00(lVar4 + 0x28,puVar6,&local_78);
        }
        else {
          *puVar6 = 0;
          puVar6[1] = 0;
          if (plVar7 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
            UNLOCK();
          }
          *puVar6 = plVar9;
          puVar6[1] = plVar7;
          *(longlong *)(lVar4 + 0x30) = *(longlong *)(lVar4 + 0x30) + 0x10;
        }
      }
      plVar9 = local_70;
      if (local_70 != (longlong *)0x0) {
        LOCK();
        plVar3 = local_70 + 1;
        lVar4 = *plVar3;
        *(int *)plVar3 = (int)*plVar3 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*local_70)(local_70);
          LOCK();
          piVar1 = (int *)((longlong)plVar9 + 0xc);
          iVar5 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar5 == 1) {
            (**(code **)(*plVar9 + 8))(plVar9);
          }
        }
      }
      lVar4 = *(longlong *)(*(longlong *)(param_1 + 8) + 0x180);
      if (*(longlong **)(lVar4 + 0x388) != *(longlong **)(lVar4 + 0x390)) {
        plVar9 = *(longlong **)(lVar4 + 0x388);
        do {
          plVar3 = plVar9 + 2;
          if (*(int *)(local_68 + 8) == *(int *)(*plVar9 + 8)) {
            FUN_14004d050();
            FUN_1400206a0(*(longlong *)(lVar4 + 0x390) + -0x10);
            *(longlong *)(lVar4 + 0x390) = *(longlong *)(lVar4 + 0x390) + -0x10;
            break;
          }
          plVar9 = plVar3;
        } while (plVar3 != *(longlong **)(lVar4 + 0x390));
      }
      if (plVar7 != (longlong *)0x0) {
        LOCK();
        plVar9 = plVar7 + 1;
        lVar4 = *plVar9;
        *(int *)plVar9 = (int)*plVar9 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*plVar7)(plVar7);
          LOCK();
          piVar1 = (int *)((longlong)plVar7 + 0xc);
          iVar5 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar5 == 1) {
            (**(code **)(*plVar7 + 8))(plVar7);
          }
        }
      }
      goto LAB_1400da4a3;
    }
    iVar5 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140349000,&local_58);
    if (iVar5 != 0) {
      local_68 = 0;
      plStack_60 = (longlong *)0x0;
      puVar6 = (undefined8 *)(**(code **)(*local_58 + 0x40))(local_58,&local_50);
      local_88 = 0;
      local_68 = FUN_1402cebe8(*puVar6,0,&ChuniChartObject::RTTI_Type_Descriptor,
                               &ChuniChartEventBPMChange::RTTI_Type_Descriptor);
      if (local_68 == 0) {
        local_68 = 0;
        plStack_60 = (longlong *)0x0;
      }
      else {
        plStack_60 = (longlong *)puVar6[1];
        *puVar6 = 0;
        puVar6[1] = 0;
      }
      if (plStack_48 != (longlong *)0x0) {
        LOCK();
        plVar7 = plStack_48 + 1;
        lVar4 = *plVar7;
        *(int *)plVar7 = (int)*plVar7 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*plStack_48)(plStack_48);
          LOCK();
          piVar1 = (int *)((longlong)plStack_48 + 0xc);
          iVar5 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar5 == 1) {
            (**(code **)(*plStack_48 + 8))(plStack_48);
          }
        }
      }
      local_78 = (longlong *)FUN_1400f3188(0x30);
      if (local_78 == (longlong *)0x0) {
        plVar7 = (longlong *)0x0;
      }
      else {
        *local_78 = 0;
        local_78[1] = 0;
        *(undefined4 *)(local_78 + 1) = 1;
        *(undefined4 *)((longlong)local_78 + 0xc) = 1;
        *local_78 = (longlong)
                    std::_Ref_count_obj2<UndoActionEventDelete<ChuniChartEventBPMChange>_>::vftable;
        local_78[2] = 0;
        local_78[3] = 0;
        local_78[4] = 0;
        local_78[5] = 0;
        *(undefined1 *)(local_78 + 3) = 0;
        local_78[4] = 0;
        local_78[5] = 0;
        local_78[2] = (longlong)UndoActionEventDelete<ChuniChartEventBPMChange>::vftable;
        plVar7 = local_78;
      }
      plVar9 = plVar7 + 2;
      if (plStack_60 != (longlong *)0x0) {
        LOCK();
        *(int *)(plStack_60 + 1) = (int)plStack_60[1] + 1;
        UNLOCK();
      }
      plVar7[4] = local_68;
      plVar3 = (longlong *)plVar7[5];
      plVar7[5] = (longlong)plStack_60;
      local_50 = plVar9;
      plStack_48 = plVar7;
      if (plVar3 != (longlong *)0x0) {
        LOCK();
        plVar2 = plVar3 + 1;
        lVar4 = *plVar2;
        *(int *)plVar2 = (int)*plVar2 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*plVar3)(plVar3);
          LOCK();
          piVar1 = (int *)((longlong)plVar3 + 0xc);
          iVar5 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar5 == 1) {
            (**(code **)(*plVar3 + 8))(plVar3);
          }
        }
      }
      lVar4 = *(longlong *)(*(longlong *)(param_1 + 8) + 400);
      if (plVar7 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
        UNLOCK();
      }
      local_78 = plVar9;
      local_70 = plVar7;
      if (((plVar9 != (longlong *)0x0) && (0 < *(int *)(lVar4 + 0x10))) && ((char)plVar7[3] == '\0')
         ) {
        *(undefined1 *)(plVar7 + 3) = 1;
        puVar6 = *(undefined8 **)(lVar4 + 0x30);
        if (puVar6 == *(undefined8 **)(lVar4 + 0x38)) {
          FUN_140020c00(lVar4 + 0x28,puVar6,&local_78);
        }
        else {
          *puVar6 = 0;
          puVar6[1] = 0;
          if (plVar7 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
            UNLOCK();
          }
          *puVar6 = plVar9;
          puVar6[1] = plVar7;
          *(longlong *)(lVar4 + 0x30) = *(longlong *)(lVar4 + 0x30) + 0x10;
        }
      }
      plVar9 = local_70;
      if (local_70 != (longlong *)0x0) {
        LOCK();
        plVar3 = local_70 + 1;
        lVar4 = *plVar3;
        *(int *)plVar3 = (int)*plVar3 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*local_70)(local_70);
          LOCK();
          piVar1 = (int *)((longlong)plVar9 + 0xc);
          iVar5 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar5 == 1) {
            (**(code **)(*plVar9 + 8))(plVar9);
          }
        }
      }
      lVar4 = *(longlong *)(*(longlong *)(param_1 + 8) + 0x180);
      if (*(longlong **)(lVar4 + 0x358) != *(longlong **)(lVar4 + 0x360)) {
        plVar9 = *(longlong **)(lVar4 + 0x358);
        do {
          plVar3 = plVar9 + 2;
          if (*(int *)(local_68 + 8) == *(int *)(*plVar9 + 8)) {
            FUN_14004d050();
            FUN_1400206a0(*(longlong *)(lVar4 + 0x360) + -0x10);
            *(longlong *)(lVar4 + 0x360) = *(longlong *)(lVar4 + 0x360) + -0x10;
            break;
          }
          plVar9 = plVar3;
        } while (plVar3 != *(longlong **)(lVar4 + 0x360));
      }
      if (plVar7 != (longlong *)0x0) {
        LOCK();
        plVar9 = plVar7 + 1;
        lVar4 = *plVar9;
        *(int *)plVar9 = (int)*plVar9 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*plVar7)(plVar7);
          LOCK();
          piVar1 = (int *)((longlong)plVar7 + 0xc);
          iVar5 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar5 == 1) {
            (**(code **)(*plVar7 + 8))(plVar7);
          }
        }
      }
      goto LAB_1400da4a3;
    }
    iVar5 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140348fd0,&local_58);
    if (iVar5 != 0) {
      local_68 = 0;
      plStack_60 = (longlong *)0x0;
      puVar6 = (undefined8 *)(**(code **)(*local_58 + 0x40))(local_58,&local_50);
      local_88 = 0;
      local_68 = FUN_1402cebe8(*puVar6,0,&ChuniChartObject::RTTI_Type_Descriptor,
                               &ChuniChartEventBeatChange::RTTI_Type_Descriptor);
      if (local_68 == 0) {
        local_68 = 0;
        plStack_60 = (longlong *)0x0;
      }
      else {
        plStack_60 = (longlong *)puVar6[1];
        *puVar6 = 0;
        puVar6[1] = 0;
      }
      if (plStack_48 != (longlong *)0x0) {
        LOCK();
        plVar7 = plStack_48 + 1;
        lVar4 = *plVar7;
        *(int *)plVar7 = (int)*plVar7 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*plStack_48)(plStack_48);
          LOCK();
          piVar1 = (int *)((longlong)plStack_48 + 0xc);
          iVar5 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar5 == 1) {
            (**(code **)(*plStack_48 + 8))(plStack_48);
          }
        }
      }
      local_78 = (longlong *)FUN_1400f3188(0x30);
      if (local_78 == (longlong *)0x0) {
        plVar7 = (longlong *)0x0;
      }
      else {
        *local_78 = 0;
        local_78[1] = 0;
        *(undefined4 *)(local_78 + 1) = 1;
        *(undefined4 *)((longlong)local_78 + 0xc) = 1;
        *local_78 = (longlong)
                    std::_Ref_count_obj2<UndoActionEventDelete<ChuniChartEventBeatChange>_>::vftable
        ;
        local_78[2] = 0;
        local_78[3] = 0;
        local_78[4] = 0;
        local_78[5] = 0;
        *(undefined1 *)(local_78 + 3) = 0;
        local_78[4] = 0;
        local_78[5] = 0;
        local_78[2] = (longlong)UndoActionEventDelete<ChuniChartEventBeatChange>::vftable;
        plVar7 = local_78;
      }
      plVar9 = plVar7 + 2;
      if (plStack_60 != (longlong *)0x0) {
        LOCK();
        *(int *)(plStack_60 + 1) = (int)plStack_60[1] + 1;
        UNLOCK();
      }
      plVar7[4] = local_68;
      plVar3 = (longlong *)plVar7[5];
      plVar7[5] = (longlong)plStack_60;
      local_50 = plVar9;
      plStack_48 = plVar7;
      if (plVar3 != (longlong *)0x0) {
        LOCK();
        plVar2 = plVar3 + 1;
        lVar4 = *plVar2;
        *(int *)plVar2 = (int)*plVar2 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*plVar3)(plVar3);
          LOCK();
          piVar1 = (int *)((longlong)plVar3 + 0xc);
          iVar5 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar5 == 1) {
            (**(code **)(*plVar3 + 8))(plVar3);
          }
        }
      }
      lVar4 = *(longlong *)(*(longlong *)(param_1 + 8) + 400);
      if (plVar7 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
        UNLOCK();
      }
      local_78 = plVar9;
      local_70 = plVar7;
      if (((plVar9 != (longlong *)0x0) && (0 < *(int *)(lVar4 + 0x10))) && ((char)plVar7[3] == '\0')
         ) {
        *(undefined1 *)(plVar7 + 3) = 1;
        puVar6 = *(undefined8 **)(lVar4 + 0x30);
        if (puVar6 == *(undefined8 **)(lVar4 + 0x38)) {
          FUN_140020c00(lVar4 + 0x28,puVar6,&local_78);
        }
        else {
          *puVar6 = 0;
          puVar6[1] = 0;
          if (plVar7 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
            UNLOCK();
          }
          *puVar6 = plVar9;
          puVar6[1] = plVar7;
          *(longlong *)(lVar4 + 0x30) = *(longlong *)(lVar4 + 0x30) + 0x10;
        }
      }
      plVar9 = local_70;
      if (local_70 != (longlong *)0x0) {
        LOCK();
        plVar3 = local_70 + 1;
        lVar4 = *plVar3;
        *(int *)plVar3 = (int)*plVar3 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*local_70)(local_70);
          LOCK();
          piVar1 = (int *)((longlong)plVar9 + 0xc);
          iVar5 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar5 == 1) {
            (**(code **)(*plVar9 + 8))(plVar9);
          }
        }
      }
      lVar4 = *(longlong *)(*(longlong *)(param_1 + 8) + 0x180);
      if (*(longlong **)(lVar4 + 0x370) != *(longlong **)(lVar4 + 0x378)) {
        plVar9 = *(longlong **)(lVar4 + 0x370);
        do {
          plVar3 = plVar9 + 2;
          if (*(int *)(local_68 + 8) == *(int *)(*plVar9 + 8)) {
            FUN_14004d050();
            FUN_1400206a0(*(longlong *)(lVar4 + 0x378) + -0x10);
            *(longlong *)(lVar4 + 0x378) = *(longlong *)(lVar4 + 0x378) + -0x10;
            break;
          }
          plVar9 = plVar3;
        } while (plVar3 != *(longlong **)(lVar4 + 0x378));
      }
      if (plVar7 != (longlong *)0x0) {
        LOCK();
        plVar9 = plVar7 + 1;
        lVar4 = *plVar9;
        *(int *)plVar9 = (int)*plVar9 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*plVar7)(plVar7);
          LOCK();
          piVar1 = (int *)((longlong)plVar7 + 0xc);
          iVar5 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar5 == 1) {
            (**(code **)(*plVar7 + 8))(plVar7);
          }
        }
      }
      goto LAB_1400da4a3;
    }
  }
  else {
    local_68 = 0;
    plStack_60 = (longlong *)0x0;
    puVar6 = (undefined8 *)(**(code **)(*local_58 + 0x40))(local_58,&local_50);
    local_88 = 0;
    local_68 = FUN_1402cebe8(*puVar6,0,&ChuniChartObject::RTTI_Type_Descriptor,
                             &ChuniChartEventTimeline::RTTI_Type_Descriptor);
    if (local_68 == 0) {
      local_68 = 0;
      plStack_60 = (longlong *)0x0;
    }
    else {
      plStack_60 = (longlong *)puVar6[1];
      *puVar6 = 0;
      puVar6[1] = 0;
    }
    if (plStack_48 != (longlong *)0x0) {
      LOCK();
      plVar7 = plStack_48 + 1;
      lVar4 = *plVar7;
      *(int *)plVar7 = (int)*plVar7 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*plStack_48)(plStack_48);
        LOCK();
        piVar1 = (int *)((longlong)plStack_48 + 0xc);
        iVar5 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar5 == 1) {
          (**(code **)(*plStack_48 + 8))(plStack_48);
        }
      }
    }
    local_78 = (longlong *)FUN_1400f3188(0x30);
    if (local_78 == (longlong *)0x0) {
      plVar7 = (longlong *)0x0;
    }
    else {
      *local_78 = 0;
      local_78[1] = 0;
      *(undefined4 *)(local_78 + 1) = 1;
      *(undefined4 *)((longlong)local_78 + 0xc) = 1;
      *local_78 = (longlong)
                  std::_Ref_count_obj2<UndoActionEventDelete<ChuniChartEventTimeline>_>::vftable;
      local_78[2] = 0;
      local_78[3] = 0;
      local_78[4] = 0;
      local_78[5] = 0;
      *(undefined1 *)(local_78 + 3) = 0;
      local_78[4] = 0;
      local_78[5] = 0;
      local_78[2] = (longlong)UndoActionEventDelete<ChuniChartEventTimeline>::vftable;
      plVar7 = local_78;
    }
    plVar9 = plVar7 + 2;
    if (plStack_60 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_60 + 1) = (int)plStack_60[1] + 1;
      UNLOCK();
    }
    plVar7[4] = local_68;
    plVar3 = (longlong *)plVar7[5];
    plVar7[5] = (longlong)plStack_60;
    local_50 = plVar9;
    plStack_48 = plVar7;
    if (plVar3 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar3 + 1;
      lVar4 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*plVar3)(plVar3);
        LOCK();
        piVar1 = (int *)((longlong)plVar3 + 0xc);
        iVar5 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar5 == 1) {
          (**(code **)(*plVar3 + 8))(plVar3);
        }
      }
    }
    lVar4 = *(longlong *)(*(longlong *)(param_1 + 8) + 400);
    if (plVar7 != (longlong *)0x0) {
      LOCK();
      *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
      UNLOCK();
    }
    local_78 = plVar9;
    local_70 = plVar7;
    if (((plVar9 != (longlong *)0x0) && (0 < *(int *)(lVar4 + 0x10))) && ((char)plVar7[3] == '\0'))
    {
      *(undefined1 *)(plVar7 + 3) = 1;
      puVar6 = *(undefined8 **)(lVar4 + 0x30);
      if (puVar6 == *(undefined8 **)(lVar4 + 0x38)) {
        FUN_140020c00(lVar4 + 0x28,puVar6,&local_78);
      }
      else {
        *puVar6 = 0;
        puVar6[1] = 0;
        if (plVar7 != (longlong *)0x0) {
          LOCK();
          *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
          UNLOCK();
        }
        *puVar6 = plVar9;
        puVar6[1] = plVar7;
        *(longlong *)(lVar4 + 0x30) = *(longlong *)(lVar4 + 0x30) + 0x10;
      }
    }
    plVar9 = local_70;
    if (local_70 != (longlong *)0x0) {
      LOCK();
      plVar3 = local_70 + 1;
      lVar4 = *plVar3;
      *(int *)plVar3 = (int)*plVar3 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*local_70)(local_70);
        LOCK();
        piVar1 = (int *)((longlong)plVar9 + 0xc);
        iVar5 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar5 == 1) {
          (**(code **)(*plVar9 + 8))(plVar9);
        }
      }
    }
    lVar4 = *(longlong *)(*(longlong *)(param_1 + 8) + 0x180);
    if (*(longlong **)(lVar4 + 0x340) != *(longlong **)(lVar4 + 0x348)) {
      plVar9 = *(longlong **)(lVar4 + 0x340);
      do {
        plVar3 = plVar9 + 2;
        if (*(int *)(local_68 + 8) == *(int *)(*plVar9 + 8)) {
          FUN_14004d050();
          FUN_1400206a0(*(longlong *)(lVar4 + 0x348) + -0x10);
          *(longlong *)(lVar4 + 0x348) = *(longlong *)(lVar4 + 0x348) + -0x10;
          break;
        }
        plVar9 = plVar3;
      } while (plVar3 != *(longlong **)(lVar4 + 0x348));
    }
    if (plVar7 != (longlong *)0x0) {
      LOCK();
      plVar9 = plVar7 + 1;
      lVar4 = *plVar9;
      *(int *)plVar9 = (int)*plVar9 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*plVar7)(plVar7);
        LOCK();
        piVar1 = (int *)((longlong)plVar7 + 0xc);
        iVar5 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar5 == 1) {
          (**(code **)(*plVar7 + 8))(plVar7);
        }
      }
    }
LAB_1400da4a3:
    plVar7 = plStack_60;
    if (plStack_60 != (longlong *)0x0) {
      LOCK();
      plVar9 = plStack_60 + 1;
      lVar4 = *plVar9;
      *(int *)plVar9 = (int)*plVar9 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*plStack_60)(plStack_60);
        LOCK();
        piVar1 = (int *)((longlong)plVar7 + 0xc);
        iVar5 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar5 == 1) {
          (**(code **)(*plVar7 + 8))(plVar7);
        }
      }
    }
    uVar8 = 1;
  }
  if (local_58 != (longlong *)0x0) {
    (**(code **)(*local_58 + 8))();
  }
LAB_1400da4e8:
  if (local_40 != (longlong *)0x0) {
    (**(code **)(*local_40 + 8))();
  }
  return uVar8;
}


=== FUN_1400da530 1400da530

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400da530(longlong param_1,int param_2,int param_3,undefined8 *param_4)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  longlong *plVar6;
  undefined8 *puVar7;
  undefined8 uVar8;
  undefined1 auStack_68 [32];
  longlong local_48;
  longlong *plStack_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  if (param_4 == (undefined8 *)0x0) {
    return 0;
  }
  lVar4 = *(longlong *)(*(longlong *)(param_1 + 8) + 0x180);
  plVar5 = *(longlong **)(lVar4 + 0x348);
  plVar6 = *(longlong **)(lVar4 + 0x340);
  if (plVar6 != plVar5) {
    do {
      if ((param_3 == *(int *)(*plVar6 + 0x24)) && (param_2 == *(int *)(*plVar6 + 0x20))) break;
      plVar6 = plVar6 + 2;
    } while (plVar6 != plVar5);
    if (plVar6 != plVar5) {
      if (plVar6[1] != 0) {
        LOCK();
        piVar1 = (int *)(plVar6[1] + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      local_48 = *plVar6;
      plStack_40 = (longlong *)plVar6[1];
      goto LAB_1400da5e8;
    }
  }
  local_48 = 0;
  plStack_40 = (longlong *)0x0;
LAB_1400da5e8:
  plVar5 = plStack_40;
  lVar4 = local_48;
  if (local_48 == 0) {
    uVar8 = 0;
  }
  else {
    uVar8 = *(undefined8 *)(param_1 + 8);
    puVar7 = (undefined8 *)FUN_1400f3188(0x28);
    if (puVar7 == (undefined8 *)0x0) {
      puVar7 = (undefined8 *)0x0;
    }
    else {
      puVar7[2] = 0;
      *(undefined4 *)((longlong)puVar7 + 0x24) = 0;
      *puVar7 = CMargretePluginEventTimelineSpeedImpl::vftable;
      puVar7[1] = 0;
      puVar7[2] = 0;
      puVar7[3] = 0;
      *(undefined4 *)(puVar7 + 4) = 0;
    }
    if (*(code **)*puVar7 == FUN_1400d4f10) {
      *(int *)(puVar7 + 4) = *(int *)(puVar7 + 4) + 1;
    }
    else {
      (**(code **)*puVar7)(puVar7);
    }
    puVar7[3] = uVar8;
    if (plVar5 != (longlong *)0x0) {
      LOCK();
      *(int *)(plVar5 + 1) = (int)plVar5[1] + 1;
      UNLOCK();
    }
    puVar7[1] = lVar4;
    plVar6 = (longlong *)puVar7[2];
    puVar7[2] = plVar5;
    if (plVar6 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar6 + 1;
      lVar4 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*plVar6)(plVar6);
        LOCK();
        piVar1 = (int *)((longlong)plVar6 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar6 + 8))(plVar6);
        }
      }
    }
    *param_4 = puVar7;
    uVar8 = 1;
  }
  if (plVar5 != (longlong *)0x0) {
    LOCK();
    plVar6 = plVar5 + 1;
    lVar4 = *plVar6;
    *(int *)plVar6 = (int)*plVar6 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar5)(plVar5);
      LOCK();
      piVar1 = (int *)((longlong)plVar5 + 0xc);
      iVar3 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar5 + 8))(plVar5);
      }
    }
  }
  return uVar8;
}


=== FUN_1400da700 1400da700

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400da700(longlong param_1,int param_2,undefined8 *param_3)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  undefined8 *puVar6;
  longlong *plVar7;
  undefined8 uVar8;
  undefined1 auStack_68 [32];
  longlong local_48;
  longlong *plStack_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  if (param_3 == (undefined8 *)0x0) {
    uVar8 = 0;
  }
  else {
    lVar4 = *(longlong *)(*(longlong *)(param_1 + 8) + 0x180);
    for (plVar7 = *(longlong **)(lVar4 + 0x388); plVar7 != *(longlong **)(lVar4 + 0x390);
        plVar7 = plVar7 + 2) {
      if (param_2 == *(int *)(*plVar7 + 0x20)) {
        if (plVar7[1] != 0) {
          LOCK();
          piVar2 = (int *)(plVar7[1] + 8);
          *piVar2 = *piVar2 + 1;
          UNLOCK();
        }
        local_48 = *plVar7;
        plStack_40 = (longlong *)plVar7[1];
        goto LAB_1400da78d;
      }
    }
    local_48 = 0;
    plStack_40 = (longlong *)0x0;
LAB_1400da78d:
    plVar7 = plStack_40;
    lVar4 = local_48;
    if (local_48 == 0) {
      uVar8 = 0;
    }
    else {
      uVar8 = *(undefined8 *)(param_1 + 8);
      puVar6 = (undefined8 *)FUN_1400f3188(0x28);
      if (puVar6 == (undefined8 *)0x0) {
        puVar6 = (undefined8 *)0x0;
      }
      else {
        puVar6[2] = 0;
        *(undefined4 *)((longlong)puVar6 + 0x24) = 0;
        *puVar6 = CMargretePluginEventNoteSpeedModifierImpl::vftable;
        puVar6[1] = 0;
        puVar6[2] = 0;
        puVar6[3] = 0;
        *(undefined4 *)(puVar6 + 4) = 0;
      }
      if (*(code **)*puVar6 == FUN_1400d4f10) {
        *(int *)(puVar6 + 4) = *(int *)(puVar6 + 4) + 1;
      }
      else {
        (**(code **)*puVar6)(puVar6);
      }
      puVar6[3] = uVar8;
      if (plVar7 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
        UNLOCK();
      }
      puVar6[1] = lVar4;
      plVar5 = (longlong *)puVar6[2];
      puVar6[2] = plVar7;
      if (plVar5 != (longlong *)0x0) {
        LOCK();
        plVar1 = plVar5 + 1;
        lVar4 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*plVar5)(plVar5);
          LOCK();
          piVar2 = (int *)((longlong)plVar5 + 0xc);
          iVar3 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar3 == 1) {
            (**(code **)(*plVar5 + 8))(plVar5);
          }
        }
      }
      *param_3 = puVar6;
      uVar8 = 1;
    }
    if (plVar7 != (longlong *)0x0) {
      LOCK();
      plVar5 = plVar7 + 1;
      lVar4 = *plVar5;
      *(int *)plVar5 = (int)*plVar5 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*plVar7)(plVar7);
        LOCK();
        piVar2 = (int *)((longlong)plVar7 + 0xc);
        iVar3 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar7 + 8))(plVar7);
        }
      }
    }
  }
  return uVar8;
}


=== FUN_1400da8c0 1400da8c0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400da8c0(longlong param_1,int param_2,undefined8 *param_3)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  undefined8 *puVar6;
  longlong *plVar7;
  undefined8 uVar8;
  undefined1 auStack_68 [32];
  longlong local_48;
  longlong *plStack_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  if (param_3 == (undefined8 *)0x0) {
    uVar8 = 0;
  }
  else {
    lVar4 = *(longlong *)(*(longlong *)(param_1 + 8) + 0x180);
    for (plVar7 = *(longlong **)(lVar4 + 0x358); plVar7 != *(longlong **)(lVar4 + 0x360);
        plVar7 = plVar7 + 2) {
      if (param_2 == *(int *)(*plVar7 + 0x20)) {
        if (plVar7[1] != 0) {
          LOCK();
          piVar2 = (int *)(plVar7[1] + 8);
          *piVar2 = *piVar2 + 1;
          UNLOCK();
        }
        local_48 = *plVar7;
        plStack_40 = (longlong *)plVar7[1];
        goto LAB_1400da94d;
      }
    }
    local_48 = 0;
    plStack_40 = (longlong *)0x0;
LAB_1400da94d:
    plVar7 = plStack_40;
    lVar4 = local_48;
    if (local_48 == 0) {
      uVar8 = 0;
    }
    else {
      uVar8 = *(undefined8 *)(param_1 + 8);
      puVar6 = (undefined8 *)FUN_1400f3188(0x28);
      if (puVar6 == (undefined8 *)0x0) {
        puVar6 = (undefined8 *)0x0;
      }
      else {
        puVar6[2] = 0;
        *(undefined4 *)((longlong)puVar6 + 0x24) = 0;
        *puVar6 = CMargretePluginEventBpmImpl::vftable;
        puVar6[1] = 0;
        puVar6[2] = 0;
        puVar6[3] = 0;
        *(undefined4 *)(puVar6 + 4) = 0;
      }
      if (*(code **)*puVar6 == FUN_1400d4f10) {
        *(int *)(puVar6 + 4) = *(int *)(puVar6 + 4) + 1;
      }
      else {
        (**(code **)*puVar6)(puVar6);
      }
      puVar6[3] = uVar8;
      if (plVar7 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
        UNLOCK();
      }
      puVar6[1] = lVar4;
      plVar5 = (longlong *)puVar6[2];
      puVar6[2] = plVar7;
      if (plVar5 != (longlong *)0x0) {
        LOCK();
        plVar1 = plVar5 + 1;
        lVar4 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*plVar5)(plVar5);
          LOCK();
          piVar2 = (int *)((longlong)plVar5 + 0xc);
          iVar3 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar3 == 1) {
            (**(code **)(*plVar5 + 8))(plVar5);
          }
        }
      }
      *param_3 = puVar6;
      uVar8 = 1;
    }
    if (plVar7 != (longlong *)0x0) {
      LOCK();
      plVar5 = plVar7 + 1;
      lVar4 = *plVar5;
      *(int *)plVar5 = (int)*plVar5 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*plVar7)(plVar7);
        LOCK();
        piVar2 = (int *)((longlong)plVar7 + 0xc);
        iVar3 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar7 + 8))(plVar7);
        }
      }
    }
  }
  return uVar8;
}


=== FUN_1400daa80 1400daa80

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400daa80(longlong param_1,int param_2,undefined8 *param_3)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  undefined8 *puVar6;
  longlong *plVar7;
  undefined8 uVar8;
  undefined1 auStack_68 [32];
  longlong local_48;
  longlong *plStack_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  if (param_3 == (undefined8 *)0x0) {
    uVar8 = 0;
  }
  else {
    lVar4 = *(longlong *)(*(longlong *)(param_1 + 8) + 0x180);
    for (plVar7 = *(longlong **)(lVar4 + 0x370); plVar7 != *(longlong **)(lVar4 + 0x378);
        plVar7 = plVar7 + 2) {
      if (param_2 == *(int *)(*plVar7 + 0x20)) {
        if (plVar7[1] != 0) {
          LOCK();
          piVar2 = (int *)(plVar7[1] + 8);
          *piVar2 = *piVar2 + 1;
          UNLOCK();
        }
        local_48 = *plVar7;
        plStack_40 = (longlong *)plVar7[1];
        goto LAB_1400dab0d;
      }
    }
    local_48 = 0;
    plStack_40 = (longlong *)0x0;
LAB_1400dab0d:
    plVar7 = plStack_40;
    lVar4 = local_48;
    if (local_48 == 0) {
      uVar8 = 0;
    }
    else {
      uVar8 = *(undefined8 *)(param_1 + 8);
      puVar6 = (undefined8 *)FUN_1400f3188(0x28);
      if (puVar6 == (undefined8 *)0x0) {
        puVar6 = (undefined8 *)0x0;
      }
      else {
        puVar6[2] = 0;
        *(undefined4 *)((longlong)puVar6 + 0x24) = 0;
        *puVar6 = CMargretePluginEventBeatChangeImpl::vftable;
        puVar6[1] = 0;
        puVar6[2] = 0;
        puVar6[3] = 0;
        *(undefined4 *)(puVar6 + 4) = 0;
      }
      if (*(code **)*puVar6 == FUN_1400d4f10) {
        *(int *)(puVar6 + 4) = *(int *)(puVar6 + 4) + 1;
      }
      else {
        (**(code **)*puVar6)(puVar6);
      }
      puVar6[3] = uVar8;
      if (plVar7 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
        UNLOCK();
      }
      puVar6[1] = lVar4;
      plVar5 = (longlong *)puVar6[2];
      puVar6[2] = plVar7;
      if (plVar5 != (longlong *)0x0) {
        LOCK();
        plVar1 = plVar5 + 1;
        lVar4 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*plVar5)(plVar5);
          LOCK();
          piVar2 = (int *)((longlong)plVar5 + 0xc);
          iVar3 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar3 == 1) {
            (**(code **)(*plVar5 + 8))(plVar5);
          }
        }
      }
      *param_3 = puVar6;
      uVar8 = 1;
    }
    if (plVar7 != (longlong *)0x0) {
      LOCK();
      plVar5 = plVar7 + 1;
      lVar4 = *plVar5;
      *(int *)plVar5 = (int)*plVar5 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*plVar7)(plVar7);
        LOCK();
        piVar2 = (int *)((longlong)plVar7 + 0xc);
        iVar3 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar7 + 8))(plVar7);
        }
      }
    }
  }
  return uVar8;
}


